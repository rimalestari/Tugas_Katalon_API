<?xml version="1.0" encoding="UTF-8"?>
<WebServiceRequestEntity>
   <description></description>
   <name>Post_User</name>
   <tag></tag>
   <elementGuidId>664f408e-048a-4035-86cb-301b741ec438</elementGuidId>
   <selectorMethod>BASIC</selectorMethod>
   <smartLocatorEnabled>false</smartLocatorEnabled>
   <useRalativeImagePath>false</useRalativeImagePath>
   <autoUpdateContent>false</autoUpdateContent>
   <connectionTimeout>-1</connectionTimeout>
   <followRedirects>true</followRedirects>
   <httpBody></httpBody>
   <httpBodyContent>{
  &quot;text&quot;: &quot;{\n    \&quot;first_name\&quot;: \&quot;${firstName}\&quot;,\n    \&quot;last_name\&quot;: \&quot;${lastname}\&quot;,\n    \&quot;username\&quot; : \&quot;${username}\&quot;,\n    \&quot;job_position\&quot; : \&quot;${jobposition}\&quot;,\n    \&quot;job_level\&quot;     : \&quot;${joblevel}\&quot;,\n    \&quot;salary\&quot;        : \&quot;${salary}\&quot;,\n    \&quot;work_duration\&quot; : ${work_duration}\n}&quot;,
  &quot;contentType&quot;: &quot;application/json&quot;,
  &quot;charset&quot;: &quot;UTF-8&quot;
}</httpBodyContent>
   <httpBodyType>text</httpBodyType>
   <httpHeaderProperties>
      <isSelected>true</isSelected>
      <matchCondition>equals</matchCondition>
      <name>apikey</name>
      <type>Main</type>
      <value>${GlobalVariable.API_KEY}</value>
      <webElementGuid>e7e1a8c2-bc45-4d56-9a14-c3370446e3cb</webElementGuid>
   </httpHeaderProperties>
   <httpHeaderProperties>
      <isSelected>true</isSelected>
      <matchCondition>equals</matchCondition>
      <name>Authorization</name>
      <type>Main</type>
      <value>${GlobalVariable.Authorization}</value>
      <webElementGuid>a8c7556e-c7be-4621-90dd-24bc3f4f3f54</webElementGuid>
   </httpHeaderProperties>
   <httpHeaderProperties>
      <isSelected>true</isSelected>
      <matchCondition>equals</matchCondition>
      <name>Content-Type</name>
      <type>Main</type>
      <value>application/json</value>
      <webElementGuid>047a5b84-7391-4c0d-9a82-25e1e3b3abcb</webElementGuid>
   </httpHeaderProperties>
   <httpHeaderProperties>
      <isSelected>true</isSelected>
      <matchCondition>equals</matchCondition>
      <name>Prefer</name>
      <type>Main</type>
      <value>${GlobalVariable.Prefer}</value>
      <webElementGuid>086e1019-a2ed-4220-832a-69cd11cf42bf</webElementGuid>
   </httpHeaderProperties>
   <katalonVersion>10.3.1</katalonVersion>
   <maxResponseSize>-1</maxResponseSize>
   <migratedVersion>5.4.1</migratedVersion>
   <path></path>
   <restRequestMethod>POST</restRequestMethod>
   <restUrl>${GlobalVariable.BASE_URL}/rest/v1/users</restUrl>
   <serviceType>RESTful</serviceType>
   <soapBody></soapBody>
   <soapHeader></soapHeader>
   <soapRequestMethod></soapRequestMethod>
   <soapServiceEndpoint></soapServiceEndpoint>
   <soapServiceFunction></soapServiceFunction>
   <socketTimeout>-1</socketTimeout>
   <useServiceInfoFromWsdl>true</useServiceInfoFromWsdl>
   <validationSteps>
      <id>27346e1f-b026-4469-ac51-c09f6f91f33c</id>
      <name>Post User Schema Validation </name>
      <type>JSON_SCHEMA</type>
      <dataType>FILE</dataType>
      <target>RESPONSE</target>
      <data>D:\\schemaGetAllUser.json</data>
      <activate>true</activate>
   </validationSteps>
   <variables>
      <defaultValue>'khalista'</defaultValue>
      <description></description>
      <id>b8adfb72-d9b4-4dad-9086-8a4e58c2374a</id>
      <masked>false</masked>
      <name>firstName</name>
   </variables>
   <variables>
      <defaultValue>'lestari'</defaultValue>
      <description></description>
      <id>ca35cc11-a954-4469-91be-a3976c115f31</id>
      <masked>false</masked>
      <name>lastName</name>
   </variables>
   <variables>
      <defaultValue>'khalistalest'</defaultValue>
      <description></description>
      <id>0074bc17-7da9-4e36-ad3b-8b824024e463</id>
      <masked>false</masked>
      <name>username</name>
   </variables>
   <variables>
      <defaultValue>'Manager'</defaultValue>
      <description></description>
      <id>6a3521ca-c5f7-4a85-95f6-3d60ec9f2f27</id>
      <masked>false</masked>
      <name>jobposition</name>
   </variables>
   <variables>
      <defaultValue>'ICT'</defaultValue>
      <description></description>
      <id>a36b17b1-801e-4669-8f6b-76dba21ee7e1</id>
      <masked>false</masked>
      <name>joblevel</name>
   </variables>
   <variables>
      <defaultValue>20000000</defaultValue>
      <description></description>
      <id>78246002-412e-42b1-b166-3ae8e5dd077b</id>
      <masked>false</masked>
      <name>salary</name>
   </variables>
   <variables>
      <defaultValue>7</defaultValue>
      <description></description>
      <id>84606cc2-6d2f-421b-a8a7-4c18adbc8c7f</id>
      <masked>false</masked>
      <name>work_duration</name>
   </variables>
   <verificationScript>import static org.assertj.core.api.Assertions.*

import com.kms.katalon.core.testobject.RequestObject
import com.kms.katalon.core.testobject.ResponseObject
import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import com.kms.katalon.core.webservice.verification.WSResponseManager

import groovy.json.JsonSlurper
import internal.GlobalVariable as GlobalVariable

RequestObject request = WSResponseManager.getInstance().getCurrentRequest()

ResponseObject response = WSResponseManager.getInstance().getCurrentResponse()

WS.verifyResponseStatusCode(response, 201)

assertThat(response.getStatusCode()).isEqualTo(201)</verificationScript>
   <wsdlAddress></wsdlAddress>
</WebServiceRequestEntity>
