package com.nitrome.engine
{
   import flash.utils.getDefinitionByName;
   
   public class Levels
   {
      
      public static var Level1:Class = Levels_Level1;
      
      public static var Level2:Class = Levels_Level2;
      
      public static var Level3:Class = Levels_Level3;
      
      public static var Level4:Class = Levels_Level4;
      
      public static var Level5:Class = Levels_Level5;
      
      public static var Level6:Class = Levels_Level6;
      
      public static var Level7:Class = Levels_Level7;
      
      public static var Level8:Class = Levels_Level8;
      
      public static var Level9:Class = Levels_Level9;
      
      public static var Level10:Class = Levels_Level10;
      
      public static var Level11:Class = Levels_Level11;
      
      public static var Level12:Class = Levels_Level12;
      
      public static var Level13:Class = Levels_Level13;
      
      public static var Level14:Class = Levels_Level14;
      
      public static var Level15:Class = Levels_Level15;
      
      public static var Level16:Class = Levels_Level16;
      
      public static var Level17:Class = Levels_Level17;
      
      public static var Level18:Class = Levels_Level18;
      
      public static var Level19:Class = Levels_Level19;
      
      public static var Level20:Class = Levels_Level20;
      
      public static const LEVEL_CLASSES:Array = [null,Level1,Level2,Level3,Level4,Level5,Level6,Level7,Level8,Level9,Level10,Level11,Level12,Level13,Level14,Level15,Level16,Level17,Level18,Level19,Level20];
      
      public function Levels()
      {
         super();
      }
      
      public static function getLevel(param1:int) : XML
      {
         return XML(new LEVEL_CLASSES[param1]());
      }
   }
}

