package § each§
{
   public final class include
   {
      
      public var § set§:Object;
      
      public var § use§:String;
      
      public var start:Number;
      
      public var §_-0p§:Number;
      
      public var § in§:String;
      
      public var priority:int;
      
      public var §_-r§:Boolean;
      
      public var §if §:include;
      
      public var §_-y§:include;
      
      public function include(param1:Object, param2:String, param3:Number, param4:Number, param5:String, param6:Boolean, param7:include = null, param8:int = 0)
      {
         var _loc9_:Boolean = true;
         var _loc10_:Boolean = false;
         while(true)
         {
            if(_loc9_ || Boolean(param2))
            {
               super();
               if(!_loc9_)
               {
                  break;
               }
               this.§ set§ = param1;
               this.§ use§ = param2;
               if(!_loc10_)
               {
                  this.start = param3;
               }
            }
            this.§_-0p§ = param4;
            break;
         }
         this.§ in§ = param5;
         loop1:
         while(true)
         {
            if(_loc9_ || Boolean(this))
            {
               this.§_-r§ = param6;
               while(true)
               {
                  if(_loc9_ || Boolean(param2))
                  {
                     if(!param7)
                     {
                        break;
                     }
                     if(_loc9_)
                     {
                        param7.§_-y§ = this;
                     }
                  }
                  this.§if § = param7;
                  if(_loc9_)
                  {
                     break;
                  }
                  break loop1;
               }
            }
            this.priority = param8;
            break;
         }
      }
   }
}

